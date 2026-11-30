import java.util.Scanner;

public class surarcone {
    public static void main(String[] args) {
        System.out.println("This is a Java program to calculate the surface area of a cone, made by Harley (a vocational highschool student)");
        Scanner scanner = new Scanner(System.in);
        System.out.print("Enter the radius: ");
        double r = scanner.nextDouble();
        System.out.print("Enter the slant height: ");
        double s = scanner.nextDouble();
        double sa = Math.PI * r * (r + s);
        System.out.printf("The surface area of the cone is: %.2f cm²%n", sa);
    }
}